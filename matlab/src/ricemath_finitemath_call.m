function [result, err] = ricemath_finitemath_call(outputs, name, varargin)
    % RICEMATH_FINITEMATH_CALL Validate real arrays and expand singleton dimensions.
    % Copyright (c) 2026 Kevin J. Rice
    vector_call = numel(varargin) == 1 && iscell(varargin{1});
    if vector_call
        varargin = varargin{1};
    end
    expand = ~vector_call && ~all(cellfun(@isscalar, varargin));
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:finitemath:invalid_input', 'Inputs must be full real numeric arrays');
        end
        if ~isa(value, 'single')
            varargin{index} = double(value);
        end
        if ~expand
            continue
        end
        left = size(shape);
        right = size(value);
        left(end + 1:numel(right)) = 1;
        right(end + 1:numel(left)) = 1;
        if any(left ~= right & left ~= 1 & right ~= 1)
            error('ricemath:finitemath:invalid_input', 'Input shapes are incompatible');
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    if ~expand
        [result, err] = invoke(outputs, name, varargin);
        return
    end
    for index = 1:numel(varargin)
        value = varargin{index};
        dims = max(ndims(shape), ndims(value));
        target = ones(1, dims);
        source = ones(1, dims);
        target(1:ndims(shape)) = size(shape);
        source(1:ndims(value)) = size(value);
        copies = target ./ max(source, 1);
        varargin{index} = repmat(value, copies);
    end
    [result, err] = invoke(outputs, name, varargin);
end

function [result, err] = invoke(outputs, name, args)
    % INVOKE Turn a returned C failure into the requested output form.
    [result, err] = ricemath_finitemath_mex(name, args{:});
    if isempty(err)
        return
    end
    switch err.kind_name
        case 'invalid_input'
            message = sprintf('invalid input %s: %s', err.field, err.reason);
        case 'length_mismatch'
            message = sprintf('slice %s has length %u, the dimensions need %u', ...
                              err.field, err.found, err.expected);
        case 'singular'
            message = 'the matrix is singular';
        otherwise
            message = sprintf('%s: %s', strrep(err.kind_name, '_', ' '), err.reason);
    end
    err.message = message;
    if outputs < 2
        error(['ricemath:finitemath:' err.kind_name], '%s', message);
    end
end
